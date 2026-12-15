pub use crate::prelude::*;

/// Detailed information about a subscription in a group.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionDetail {
    /// The subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The product path associated with the subscription.
    #[serde(rename = "baseSubscriptionProduct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_subscription_product: Option<String>,
    /// The display name of the product.
    #[serde(rename = "baseSubscriptionProductDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_subscription_product_display: Option<String>,
    /// Timestamp of the current period start.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Human-readable display of the start date.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO8601 formatted start date.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// Timestamp of the next billing date.
    #[serde(rename = "nextPeriodDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date: Option<i64>,
    /// Human-readable display of the next billing date.
    #[serde(rename = "nextPeriodDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date_display: Option<String>,
    /// ISO8601 formatted next billing date.
    #[serde(rename = "nextPeriodDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_period_date_display_iso8601: Option<String>,
    /// Current status of the subscription relative to co-terming.
    #[serde(rename = "coTermStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_status: Option<String>,
    /// The formatted renewal amount.
    #[serde(rename = "renewalAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renewal_amount: Option<String>,
}

impl SubscriptionDetail {
    pub fn builder() -> SubscriptionDetailBuilder {
        <SubscriptionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionDetailBuilder {
    subscription: Option<String>,
    base_subscription_product: Option<String>,
    base_subscription_product_display: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    next_period_date: Option<i64>,
    next_period_date_display: Option<String>,
    next_period_date_display_iso8601: Option<String>,
    co_term_status: Option<String>,
    renewal_amount: Option<String>,
}

impl SubscriptionDetailBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn base_subscription_product(mut self, value: impl Into<String>) -> Self {
        self.base_subscription_product = Some(value.into());
        self
    }

    pub fn base_subscription_product_display(mut self, value: impl Into<String>) -> Self {
        self.base_subscription_product_display = Some(value.into());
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

    pub fn co_term_status(mut self, value: impl Into<String>) -> Self {
        self.co_term_status = Some(value.into());
        self
    }

    pub fn renewal_amount(mut self, value: impl Into<String>) -> Self {
        self.renewal_amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionDetail`].
    pub fn build(self) -> Result<SubscriptionDetail, BuildError> {
        Ok(SubscriptionDetail {
            subscription: self.subscription,
            base_subscription_product: self.base_subscription_product,
            base_subscription_product_display: self.base_subscription_product_display,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            next_period_date: self.next_period_date,
            next_period_date_display: self.next_period_date_display,
            next_period_date_display_iso8601: self.next_period_date_display_iso8601,
            co_term_status: self.co_term_status,
            renewal_amount: self.renewal_amount,
        })
    }
}
