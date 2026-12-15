pub use crate::prelude::*;

/// Estimation details for a single subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionEstimate {
    /// The subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Timezone code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Timestamp of the period start.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Display string for period start.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO8601 string for period start.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// Timestamp of the period end.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Display string for period end.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// ISO8601 string for period end.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Number of periods remaining.
    #[serde(rename = "remainingPeriods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_periods: Option<i64>,
    /// Timestamp of the next charge.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
    /// Display string for next charge.
    #[serde(rename = "nextChargeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display: Option<String>,
    /// ISO8601 string for next charge.
    #[serde(rename = "nextChargeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display_iso8601: Option<String>,
    /// Whether the subscription supports proration.
    #[serde(rename = "isProratable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_proratable: Option<bool>,
    /// Status of the proration calculation.
    #[serde(rename = "prorationStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_status: Option<String>,
    #[serde(rename = "currentPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_plan: Option<PlanSnapshot>,
    #[serde(rename = "proposedPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposed_plan: Option<PlanSnapshot>,
    #[serde(rename = "amountDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_due: Option<AmountDue>,
    #[serde(rename = "discountTotals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_totals: Option<DiscountTotals>,
    /// Overall status of the estimate for this subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl SubscriptionEstimate {
    pub fn builder() -> SubscriptionEstimateBuilder {
        <SubscriptionEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEstimateBuilder {
    subscription: Option<String>,
    currency: Option<String>,
    timezone: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    remaining_periods: Option<i64>,
    next_charge_date: Option<i64>,
    next_charge_date_display: Option<String>,
    next_charge_date_display_iso8601: Option<String>,
    is_proratable: Option<bool>,
    proration_status: Option<String>,
    current_plan: Option<PlanSnapshot>,
    proposed_plan: Option<PlanSnapshot>,
    amount_due: Option<AmountDue>,
    discount_totals: Option<DiscountTotals>,
    status: Option<String>,
}

impl SubscriptionEstimateBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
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

    pub fn remaining_periods(mut self, value: i64) -> Self {
        self.remaining_periods = Some(value);
        self
    }

    pub fn next_charge_date(mut self, value: i64) -> Self {
        self.next_charge_date = Some(value);
        self
    }

    pub fn next_charge_date_display(mut self, value: impl Into<String>) -> Self {
        self.next_charge_date_display = Some(value.into());
        self
    }

    pub fn next_charge_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.next_charge_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn is_proratable(mut self, value: bool) -> Self {
        self.is_proratable = Some(value);
        self
    }

    pub fn proration_status(mut self, value: impl Into<String>) -> Self {
        self.proration_status = Some(value.into());
        self
    }

    pub fn current_plan(mut self, value: PlanSnapshot) -> Self {
        self.current_plan = Some(value);
        self
    }

    pub fn proposed_plan(mut self, value: PlanSnapshot) -> Self {
        self.proposed_plan = Some(value);
        self
    }

    pub fn amount_due(mut self, value: AmountDue) -> Self {
        self.amount_due = Some(value);
        self
    }

    pub fn discount_totals(mut self, value: DiscountTotals) -> Self {
        self.discount_totals = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEstimate`].
    pub fn build(self) -> Result<SubscriptionEstimate, BuildError> {
        Ok(SubscriptionEstimate {
            subscription: self.subscription,
            currency: self.currency,
            timezone: self.timezone,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            remaining_periods: self.remaining_periods,
            next_charge_date: self.next_charge_date,
            next_charge_date_display: self.next_charge_date_display,
            next_charge_date_display_iso8601: self.next_charge_date_display_iso8601,
            is_proratable: self.is_proratable,
            proration_status: self.proration_status,
            current_plan: self.current_plan,
            proposed_plan: self.proposed_plan,
            amount_due: self.amount_due,
            discount_totals: self.discount_totals,
            status: self.status,
        })
    }
}
