pub use crate::prelude::*;

/// Response containing pricing and proration estimates.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CoTermEstimateResponse {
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
    /// Account ID associated with the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The currency code for the estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The timezone used for the estimate dates.
    #[serde(rename = "UTC")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utc: Option<String>,
    /// Timestamp of the estimated period start.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Human-readable display of the period start date.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO8601 formatted string of the period start date.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// Timestamp of the estimated period end.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Human-readable display of the period end date.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// ISO8601 formatted string of the period end date.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Detailed breakdown of the estimate per subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<SubscriptionEstimate>>,
    #[serde(rename = "amountDueTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_due_total: Option<AmountDue>,
}

impl CoTermEstimateResponse {
    pub fn builder() -> CoTermEstimateResponseBuilder {
        <CoTermEstimateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermEstimateResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    co_term_group_id: Option<String>,
    account: Option<String>,
    currency: Option<String>,
    utc: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    subscriptions: Option<Vec<SubscriptionEstimate>>,
    amount_due_total: Option<AmountDue>,
}

impl CoTermEstimateResponseBuilder {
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

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn utc(mut self, value: impl Into<String>) -> Self {
        self.utc = Some(value.into());
        self
    }

    pub fn period_start_date(mut self, value: i64) -> Self {
        self.period_start_date = Some(value);
        self
    }

    pub fn period_start_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display = Some(value.into());
        self
    }

    pub fn period_start_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn period_end_date(mut self, value: i64) -> Self {
        self.period_end_date = Some(value);
        self
    }

    pub fn period_end_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display = Some(value.into());
        self
    }

    pub fn period_end_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn subscriptions(mut self, value: Vec<SubscriptionEstimate>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    pub fn amount_due_total(mut self, value: AmountDue) -> Self {
        self.amount_due_total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermEstimateResponse`].
    pub fn build(self) -> Result<CoTermEstimateResponse, BuildError> {
        Ok(CoTermEstimateResponse {
            action: self.action,
            result: self.result,
            co_term_group_id: self.co_term_group_id,
            account: self.account,
            currency: self.currency,
            utc: self.utc,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            subscriptions: self.subscriptions,
            amount_due_total: self.amount_due_total,
        })
    }
}
